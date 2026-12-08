import {
    Body,
    ClassSerializerInterceptor,
    Controller,
    Delete,
    Get,
    Param,
    Patch,
    Post,
    UnauthorizedException,
    UseInterceptors,
} from '@nestjs/common';
import { CommonParamDto } from '../../common/dtos/common.param.dto';
import { OwnershipScope } from '../../common/libraries/ownership.scope';
import { ProcessCommonFind } from '../../common/libraries/process.common.find';
import { OwnerAccessService } from '../../user/services/owner.access.service';
import { AddTransactionCategoryDto } from '../dtos/add.transaction.category.dto';
import { TransactionCategoryFindDto } from '../dtos/transaction.category.find.dto';
import { TransactionCategoryListFilterDto } from '../dtos/transaction.category.list.filter.dto';
import { TransactionCategoryEntity } from '../entities/transaction.category.entity';
import { transactionCategoryFindConfig } from '../libraries/transaction.category.find.config';
import { ProcessTransactionCategoryData } from '../libraries/process.transaction.category.data';
import { ProcessTransactionCategoryList } from '../libraries/process.transaction.category.list';
import { UserTransactionCategoryService } from '../services/user.transaction.category.service';

@Controller('user/transaction-categories')
export class UserTransactionCategoryController {
    constructor(
        private readonly userTransactionCategoryService: UserTransactionCategoryService,
        private readonly ownerAccessService: OwnerAccessService,
    ) {}

    @Post('search')
    async search(@Body() body: TransactionCategoryListFilterDto) {
        const owner = await this.ownerAccessService.validateAccess();

        return new ProcessTransactionCategoryList(
            OwnershipScope.forOwner(owner),
        ).process(body);
    }

    @Post('find')
    async find(@Body() body: TransactionCategoryFindDto) {
        const owner = await this.ownerAccessService.validateAccess();

        return new ProcessCommonFind(
            TransactionCategoryEntity,
            transactionCategoryFindConfig(OwnershipScope.forOwner(owner)),
        ).process(body);
    }

    @Post()
    async create(@Body() body: AddTransactionCategoryDto) {
        const owner = await this.ownerAccessService.validateAccess();

        return new ProcessTransactionCategoryData(
            OwnershipScope.forOwner(owner),
        ).process(body);
    }

    @UseInterceptors(ClassSerializerInterceptor)
    @Get(':id')
    async show(@Param() params: CommonParamDto) {
        const owner = await this.ownerAccessService.validateAccess();

        const record = await TransactionCategoryEntity.first(params.id, {
            relations: [],
        });
        if (!OwnershipScope.forOwner(owner).owns(record))
            throw new UnauthorizedException();

        return record;
    }

    @Patch(':id/activate')
    @UseInterceptors(ClassSerializerInterceptor)
    async activate(@Param() params: CommonParamDto) {
        const owner = await this.ownerAccessService.validateAccess();

        return this.userTransactionCategoryService.updateActiveStatus(
            params.id,
            owner.id,
            true,
        );
    }

    @Patch(':id/deactivate')
    @UseInterceptors(ClassSerializerInterceptor)
    async deactivate(@Param() params: CommonParamDto) {
        const owner = await this.ownerAccessService.validateAccess();

        return this.userTransactionCategoryService.updateActiveStatus(
            params.id,
            owner.id,
            false,
        );
    }

    @UseInterceptors(ClassSerializerInterceptor)
    @Delete(':id')
    async remove(@Param() params: CommonParamDto) {
        const owner = await this.ownerAccessService.validateAccess();

        const record = await TransactionCategoryEntity.first(params.id);
        if (!OwnershipScope.forOwner(owner).owns(record))
            throw new UnauthorizedException();

        return record.softDelete();
    }
}
